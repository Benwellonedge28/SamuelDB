---
document_id: "SDB-DOC-D4CACC00D1BD4A5FA964"
title: "Proposed Temporal phase-1 contract: src/selection/exact_commit.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/src/selection/exact_commit.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/src/selection/exact_commit.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/src/selection/exact_commit.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-D4CACC00D1BD4A5FA964-R230-01","REQ-D4CACC00D1BD4A5FA964-R230-02","REQ-D4CACC00D1BD4A5FA964-R239-01","REQ-D4CACC00D1BD4A5FA964-R240-01"]
test_ids: ["TEST-D4CACC00D1BD4A5FA964-R230-01","TEST-D4CACC00D1BD4A5FA964-R230-02","TEST-D4CACC00D1BD4A5FA964-R239-01","TEST-D4CACC00D1BD4A5FA964-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-D4CACC00D1BD4A5FA964-R230-01","test":"TEST-D4CACC00D1BD4A5FA964-R230-01","status":"NotRun"},{"requirement":"REQ-D4CACC00D1BD4A5FA964-R230-02","test":"TEST-D4CACC00D1BD4A5FA964-R230-02","status":"NotRun"},{"requirement":"REQ-D4CACC00D1BD4A5FA964-R239-01","test":"TEST-D4CACC00D1BD4A5FA964-R239-01","status":"NotRun"},{"requirement":"REQ-D4CACC00D1BD4A5FA964-R240-01","test":"TEST-D4CACC00D1BD4A5FA964-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — src/selection/exact_commit.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns coordinate a single exact after-base CommitThrough(n) request to existing authorized Backup/Recovery target resolver and reconcile its response to the original exact request, using independent lineage and coverage comparisons.

## Does not own

Does not perform WAL replay, scan/archive parsing, choose nearest commit, reconstruct typed rows, calculate hashes, manage snapshots, allocate a commit, verify signatures or schedule query operations.

## Responsibility and integration

```text
api/request and approved current host/source binding
    ↓
exact_commit (compare scope, route original exact target, ask owner for full exact verified cutoff, retain returned lease/evidence under original custody)
    ↓
api/evidence
    ↓
Query historical.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-D4CACC00D1BD4A5FA964-R230-01.** After rights qualification, require named selected exact B1 anchor and H1 extent, mode/profile, lineage identity, strictly after-base n, verified full extent and exactly one verified Commit at n. Owner validates all frames including later contradictory or corrupt suffix; returned selected cut includes all validated terminal units before/through n only. Later abort at equal frontier, later commit, separate allocation-only facts, and structural End excluded. No logical row inspection until owner result qualified. On failure/cancel release own temporary proposal; admitted owner lease remains until owner verified drain, never switch archive. No iteration/replay algorithm or wall-clock fallback.

**REQ-D4CACC00D1BD4A5FA964-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-D4CACC00D1BD4A5FA964-R230-01 (NotRun; verifies REQ-D4CACC00D1BD4A5FA964-R230-01).** With base 5, valid commit 6 then abort then commit 7, request CommitThrough(6): actual target must be commit 6, no later abort/7. Missing/duplicate commit6, same frontier wrong terminal, foreign lineage, missing full extent, corrupt later suffix, cancellation and resource failure give no result. Repeated exact request with unchanged qualified owner evidence yields same selection. Query and end-to-end archive verifier are external prerequisites and NotRun.

**TEST-D4CACC00D1BD4A5FA964-R230-02 (NotRun; verifies REQ-D4CACC00D1BD4A5FA964-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [116-sdl-t1-historical-query-profile.md](../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) · [93-d1c-h1-archive-coverage.md](../../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [point_in_time.contract.md](../../../samueldb-backup/src/point_in_time.contract.md) · [replay.contract.md](../../../samueldb-recovery/src/replay.contract.md) · [historical.contract.md](../../../samueldb-query/src/execution/historical.contract.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-D4CACC00D1BD4A5FA964-R239-01.** After trusted current source and strictly after-base n call Backup inspect_exact_target(&H1Archive, StructuralTarget::CommitThrough(n), independent expected StructuralCut,g,c). Verify original exact footers, writer/object/ordinal/Commit, F=n/H. Preserve source pins and grant through future Recovery archive full semantic adapter validating all required later logical units; no use of MixedReopenedCandidate::select_historical as substitute. No replay in Temporal; missing adapter/current authorization prevents Query handoff.

**TEST-D4CACC00D1BD4A5FA964-R239-01 (NotRun; verifies REQ-D4CACC00D1BD4A5FA964-R239-01).** Synthetic linked mode3 F0→Commit1→Reserve3→Abort selects Commit1 physical position and H at that point. Corrupt later record, same F wrong kind/locator/H, foreign source, mismatching expectation/nonempty unqualified base: refuse. Actual Query release NotRun.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../../samueldb-query/src/execution/historical.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-D4CACC00D1BD4A5FA964-R240-01.** First CommitThrough typed point requires exact B1/H1 structural and semantic cut plus original source pin and current Security before lookup; existing Backup structural cut F/H/locator insufficient. Recovery retained-genesis and archive-typed-fixture separate inert roles. Query point output requires original Core shared policy/revocation gate; no duplicated Temporal replay/comparison algorithm.

**TEST-D4CACC00D1BD4A5FA964-R240-01 (NotRun; verifies REQ-D4CACC00D1BD4A5FA964-R240-01).** Later Abort/Allocation at same F excluded; corrupted later required history blocks source; wrong expected footer/physical Commit/H, expired source, revoke-first all deny.

Controlling proposal: [Temporal master](../../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
