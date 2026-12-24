---
document_id: "SDB-DOC-BFCEF078740016845C8F"
title: "Proposed Temporal phase-1 contract: src/lib.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/src/lib.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/src/lib.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-BFCEF078740016845C8F-R230-01","REQ-BFCEF078740016845C8F-R230-02","REQ-BFCEF078740016845C8F-R239-01","REQ-BFCEF078740016845C8F-R240-01"]
test_ids: ["TEST-BFCEF078740016845C8F-R230-01","TEST-BFCEF078740016845C8F-R230-02","TEST-BFCEF078740016845C8F-R239-01","TEST-BFCEF078740016845C8F-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-BFCEF078740016845C8F-R230-01","test":"TEST-BFCEF078740016845C8F-R230-01","status":"NotRun"},{"requirement":"REQ-BFCEF078740016845C8F-R230-02","test":"TEST-BFCEF078740016845C8F-R230-02","status":"NotRun"},{"requirement":"REQ-BFCEF078740016845C8F-R239-01","test":"TEST-BFCEF078740016845C8F-R239-01","status":"NotRun"},{"requirement":"REQ-BFCEF078740016845C8F-R240-01","test":"TEST-BFCEF078740016845C8F-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — src/lib.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns single default-off design façade for the proposed exact commit historical orchestration cell. Expose only the selected inert request/evidence and resolution interfaces when its graph is approved.

## Does not own

Do not create a database, activate a runtime profile/Cargo member, expose an archive implementation, current rights, typed row executor, value types, clocks or temporal mutation. Internal chronology/history helpers stay private.

## Responsibility and integration

```text
Explicit selected exact-commit historical profile + current host-authorized history request
    ↓
temporal coordination façade
    ↓
existing Query historical binding only after independent owner availability. No default/fallback entry.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-BFCEF078740016845C8F-R230-01.** Only api/{mod,request,evidence}, selection/{mod,exact_commit}, chronology/{mod,comparability}, history/{mod,coverage}, lib may be selected for this proposed library. Before activation require exact source/dependency graph, opaque owner-interface and independent qualification. No other planned source position is implied by broad crate title.

**REQ-BFCEF078740016845C8F-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-BFCEF078740016845C8F-R230-01 (NotRun; verifies REQ-BFCEF078740016845C8F-R230-01).** Compile default-off with no active temporal package/selector until an approved graph exists; after separate admission, verify closed source/module set and negative compile checks (no temporal writer, archive decoder, public raw proof constructor). All tests NotRun.

**TEST-BFCEF078740016845C8F-R230-02 (NotRun; verifies REQ-BFCEF078740016845C8F-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [historical.contract.md](../../samueldb-query/src/execution/historical.contract.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [116-sdl-t1-historical-query-profile.md](../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-BFCEF078740016845C8F-R239-01.** Keep default-off façade dormant until T239-A–E. Phase1 exact CommitThrough; Backup and Recovery cells distinct, no generic runtime. If eventual façade only aliases exact existing owner, retain it there; nine library subroles and lib/test proposal remain unregistered. No manifest/edge before approval.

**TEST-BFCEF078740016845C8F-R239-01 (NotRun; verifies REQ-BFCEF078740016845C8F-R239-01).** Check existing Cargo and inventory. Reject direct WAL/Encoding/Native/Transaction convenience edge, generic fabricated source, feature union, raw owner constructor or activation.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../samueldb-query/src/execution/historical.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-BFCEF078740016845C8F-R240-01.** Recommend alias for first historical point. Actual Backup/Recovery own cut and typed source, Security current rights, Query projection, Core release. No Temporal runtime façade or package for CommitThrough. Keep existing proposed role and 331-role inventory for comparative future capability. New default-off owner profile proposed history-commit-point1 on D1C only, not available.

**TEST-BFCEF078740016845C8F-R240-01 (NotRun; verifies REQ-BFCEF078740016845C8F-R240-01).** Verify no Temporal package/manifest/registration or hidden graph; actual historical point owner wiring separately reviewed.

Controlling proposal: [Temporal master](../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
