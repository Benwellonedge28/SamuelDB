---
document_id: "SDB-DOC-C5930AD8079AF765BFD3"
title: "Proposed Temporal phase-1 contract: src/chronology/comparability.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/src/chronology/comparability.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/src/chronology/comparability.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/src/chronology/comparability.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-C5930AD8079AF765BFD3-R230-01","REQ-C5930AD8079AF765BFD3-R230-02","REQ-C5930AD8079AF765BFD3-R239-01","REQ-C5930AD8079AF765BFD3-R240-01"]
test_ids: ["TEST-C5930AD8079AF765BFD3-R230-01","TEST-C5930AD8079AF765BFD3-R230-02","TEST-C5930AD8079AF765BFD3-R239-01","TEST-C5930AD8079AF765BFD3-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-C5930AD8079AF765BFD3-R230-01","test":"TEST-C5930AD8079AF765BFD3-R230-01","status":"NotRun"},{"requirement":"REQ-C5930AD8079AF765BFD3-R230-02","test":"TEST-C5930AD8079AF765BFD3-R230-02","status":"NotRun"},{"requirement":"REQ-C5930AD8079AF765BFD3-R239-01","test":"TEST-C5930AD8079AF765BFD3-R239-01","status":"NotRun"},{"requirement":"REQ-C5930AD8079AF765BFD3-R240-01","test":"TEST-C5930AD8079AF765BFD3-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — src/chronology/comparability.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns verify whether separately supplied original source and owner observation refer to the same exact accepted immutable recorded-history scope, using opaque authoritative identity/reference comparison. Only compare native commit scalar values after that condition is satisfied.

## Does not own

No new lineage persistence, identity generator, numeric date/timestamp conversion, hashing-as-authority, distributed clocks or cross-branch comparator.

## Responsibility and integration

```text
Original host-approved source/profile/lineage and owner observation
    ↓
comparability
    ↓
private result comparable or incomparable/unavailable
    ↓
coverage and exact_commit.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-C5930AD8079AF765BFD3-R230-01.** StoreID, equal ordinal, repeated display label, same digest assertion or same row content does not imply same lineage. Both inputs must be within the same owner-verified named base/extent context and approved profile; no cross-mode equivalence. Exact stable comparisons, charge actual work against original request, do not disclose raw labels in mismatch diagnostics. Ordering of positions is native checked u64 only.

**REQ-C5930AD8079AF765BFD3-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-C5930AD8079AF765BFD3-R230-01 (NotRun; verifies REQ-C5930AD8079AF765BFD3-R230-01).** Use exact source A commit 6 and exact source A 7 (well ordered), A6 vs B6 with equal StoreID/display name but different accepted lineage (incomparable), missing source witness (unavailable), mode2 vs mode3 identical ordinal (incomparable); no fallback to clock.

**TEST-C5930AD8079AF765BFD3-R230-02 (NotRun; verifies REQ-C5930AD8079AF765BFD3-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [temporal_context.contract.md](../../../samueldb-types/src/temporal_context.contract.md) · [118-sdl-bitemporal-and-clock-boundary.md](../../../../docs/implementation/118-sdl-bitemporal-and-clock-boundary.md) · [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [point_in_time.contract.md](../../../samueldb-backup/src/point_in_time.contract.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-C5930AD8079AF765BFD3-R239-01.** Require common qualified lineage/profile and immutable B1/H1 identity; future cross-extent chronology requires independent authorized continuity. StructuralCut and HistoricalScope equality is inert, not authentication, cross-cell equivalence or cross-mode comparability. Compare native u64 F only after common scope; preserve physical terminal distinction.

**TEST-C5930AD8079AF765BFD3-R239-01 (NotRun; verifies REQ-C5930AD8079AF765BFD3-R239-01).** A6/A7 same admitted source compare; A6/B6 identical F,H,store but different footer/incarnation refused, mode2/mode3 incomparable, absent owner proof unavailable.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../../samueldb-query/src/execution/historical.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-C5930AD8079AF765BFD3-R240-01.** Keep comparative chronology deferred: same independently authorized immutable B1/H1 context and mode3 required, native F ordering only then. No Recovery retained-genesis scope equivalence. Cross-extent lineage requires independent continuity proof.

**TEST-C5930AD8079AF765BFD3-R240-01 (NotRun; verifies REQ-C5930AD8079AF765BFD3-R240-01).** Equal F/H/store across distinct footer/source/incarnation still incomparable; no runtime comparator or graph admitted.

Controlling proposal: [Temporal master](../../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
