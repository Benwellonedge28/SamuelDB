---
document_id: "SDB-DOC-5A382D6F0F0DB54EA513"
title: "Proposed Temporal phase-1 contract: src/api/mod.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/src/api/mod.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/src/api/mod.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/src/api/mod.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-5A382D6F0F0DB54EA513-R230-01","REQ-5A382D6F0F0DB54EA513-R230-02","REQ-5A382D6F0F0DB54EA513-R239-01","REQ-5A382D6F0F0DB54EA513-R240-01"]
test_ids: ["TEST-5A382D6F0F0DB54EA513-R230-01","TEST-5A382D6F0F0DB54EA513-R230-02","TEST-5A382D6F0F0DB54EA513-R239-01","TEST-5A382D6F0F0DB54EA513-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-5A382D6F0F0DB54EA513-R230-01","test":"TEST-5A382D6F0F0DB54EA513-R230-01","status":"NotRun"},{"requirement":"REQ-5A382D6F0F0DB54EA513-R230-02","test":"TEST-5A382D6F0F0DB54EA513-R230-02","status":"NotRun"},{"requirement":"REQ-5A382D6F0F0DB54EA513-R239-01","test":"TEST-5A382D6F0F0DB54EA513-R239-01","status":"NotRun"},{"requirement":"REQ-5A382D6F0F0DB54EA513-R240-01","test":"TEST-5A382D6F0F0DB54EA513-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — src/api/mod.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns single temporal-facing interface boundary for consumer-independent exact commit orchestration. Expose only request and evidence discriminants through nominated façade; preserve owner-returned typed handles without redesigning them.

## Does not own

No duplicate interfaces from StorageApi, Query, Recovery, Security or language-api. No parsing, raw cursor construction, or caller-supplied grants.

## Responsibility and integration

```text
Qualified host-selected history context + exact target
    ↓
API boundary
    ↓
selection/exact_commit; authorized evidence
    ↓
API evidence adapter
    ↓
approved Query consumer.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-5A382D6F0F0DB54EA513-R230-01.** The API may admit only one typed target CommitThrough(n) in Phase1 (positive u64, strictly after exact base). Base and terminal variants retain original language/backup owners and are outside this proposed cell. Constructor/trait exact Rust signatures and dependency direction remain owner-reviewed holds.

**REQ-5A382D6F0F0DB54EA513-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-5A382D6F0F0DB54EA513-R230-01 (NotRun; verifies REQ-5A382D6F0F0DB54EA513-R230-01).** Attempt to use BASE, TERMINAL, AllocationThrough, wall clock, raw digest-as-trust, and unknown capability with the proposed exact-commit cell: all refuse rather than translating silently. No public hidden history details or default retarget.

**TEST-5A382D6F0F0DB54EA513-R230-02 (NotRun; verifies REQ-5A382D6F0F0DB54EA513-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [116-sdl-t1-historical-query-profile.md](../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) · [engine.contract.md](../../../samueldb-storage-api/src/engine.contract.md) · [point_in_time.contract.md](../../../samueldb-backup/src/point_in_time.contract.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-5A382D6F0F0DB54EA513-R239-01.** Proposed API accepts positive u64 commit and original opaque source/current rights only. Backup StructuralTarget offers CommitThrough and PhysicalThrough; Recovery HistoricalTarget offers CommitThrough and TerminalThrough. Do not re-export these unions or collapse lifetimes. Detached StructuralInspection and retained-genesis HistoricalSelection are not an admitted archive source. Future sealed owner provenance/current rights/pin required.

**TEST-5A382D6F0F0DB54EA513-R239-01 (NotRun; verifies REQ-5A382D6F0F0DB54EA513-R239-01).** Pass each other selector and copied evidence as source; refuse allocation, abort, BASE, terminal, stale/foreign raw handle before protected lookup. Owner wiring NotRun.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../../samueldb-query/src/execution/historical.rs) · [crates/samueldb-security/src/authorization.rs](../../../samueldb-security/src/authorization.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-5A382D6F0F0DB54EA513-R240-01.** First narrow mode3 CommitThrough typed point request belongs Query owner, not Temporal duplicate. Proposed exact immutable relation ObjectID, typed canonical key, distinct nonempty ordered projection field IDs. Core original counted attempt and Security current permit; injected static StorageApi port, no generic source constructor or transport. No scan/order/WHERE/SQL/SDL.

**TEST-5A382D6F0F0DB54EA513-R240-01 (NotRun; verifies REQ-5A382D6F0F0DB54EA513-R240-01).** Unauthorized or foreign source, wrong target, unsupported query shape refuses before protected lookup; no substitute retained-genesis or BASE fixture.

Controlling proposal: [Temporal master](../../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
