---
document_id: "SDB-DOC-78B343F685B733A2C88A"
title: "Proposed Temporal phase-1 contract: src/history/coverage.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/src/history/coverage.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/src/history/coverage.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/src/history/coverage.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-78B343F685B733A2C88A-R230-01","REQ-78B343F685B733A2C88A-R230-02","REQ-78B343F685B733A2C88A-R239-01","REQ-78B343F685B733A2C88A-R240-01"]
test_ids: ["TEST-78B343F685B733A2C88A-R230-01","TEST-78B343F685B733A2C88A-R230-02","TEST-78B343F685B733A2C88A-R239-01","TEST-78B343F685B733A2C88A-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-78B343F685B733A2C88A-R230-01","test":"TEST-78B343F685B733A2C88A-R230-01","status":"NotRun"},{"requirement":"REQ-78B343F685B733A2C88A-R230-02","test":"TEST-78B343F685B733A2C88A-R230-02","status":"NotRun"},{"requirement":"REQ-78B343F685B733A2C88A-R239-01","test":"TEST-78B343F685B733A2C88A-R239-01","status":"NotRun"},{"requirement":"REQ-78B343F685B733A2C88A-R240-01","test":"TEST-78B343F685B733A2C88A-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — src/history/coverage.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns compare completeness eligibility for an original exact requested history source/cut. Own only the temporal requirement comparison, not establishment of physical/semantic coverage.

## Does not own

Does not own archive validation, retained version graph, legal hold/erasure policy, snapshot admission, terminal lookup or proof mint.

## Responsibility and integration

```text
Backup/Recovery independent exact coverage evidence + current policy eligibility and original source target
    ↓
coverage comparison
    ↓
exact_commit. No target enumeration if unauthorized.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-78B343F685B733A2C88A-R230-01.** Require same source lineage/profile and accepted base+extent, independently verified complete extent and exact matching target commit; explicit unavailable/incomplete/gap/corrupt/unknown or unqualified owner refusal remains a refusal. H1 captures lagging sealed coverage only, not live frontier; empty replacement bridge disallowed in existing H1 mode. Policy-erased data must not be reconstructed by searching another source. A terminal coverage cursor is not a row absence or commit proof.

**REQ-78B343F685B733A2C88A-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-78B343F685B733A2C88A-R230-01 (NotRun; verifies REQ-78B343F685B733A2C88A-R230-01).** Exact numeric range 6..8 with missing 7/foreign extent/unsealed tail/corrupt later unit or policy erasure refuses target 7. A valid complete owner witness with unique exact commit 7 produces only eligibility candidate. A later floor/lease change invalidates new admission; admitted owner pin drain remains owner-managed.

**TEST-78B343F685B733A2C88A-R230-02 (NotRun; verifies REQ-78B343F685B733A2C88A-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [93-d1c-h1-archive-coverage.md](../../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [verification.contract.md](../../../samueldb-backup/src/verification.contract.md) · [retention.contract.md](../../../samueldb-mvcc/src/retention.contract.md) · [retention.contract.md](../../../samueldb-governance/src/retention.contract.md) · [validation.contract.md](../../../samueldb-recovery/src/validation.contract.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-78B343F685B733A2C88A-R239-01.** Use Backup H1Archive history exact CommitThrough structural witness; WAL verifies first header, whole predecessor, unique physical objects; Backup verifies full extent footer, prefix identities, contiguous allocation frontier and commit intervals. Structure only, not typed old-version/schema/policy/receipt proof or current access. Require Recovery-owned archive semantic adapter and current retention; no direct WAL duplicate route or range fallback.

**TEST-78B343F685B733A2C88A-R239-01 (NotRun; verifies REQ-78B343F685B733A2C88A-R239-01).** Omission of reserve-only middle, corrupt later suffix, wrong base, missing commit refuse. Structurally valid later semantic corruption still must block publication via future Recovery adapter. Exact authorized current source and erasure checks held.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../../samueldb-query/src/execution/historical.rs) · [crates/samueldb-backup/src/snapshot.rs](../../../samueldb-backup/src/snapshot.rs) · [crates/samueldb-wal/src/archive.rs](../../../samueldb-wal/src/archive.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-78B343F685B733A2C88A-R240-01.** Existing Backup inspect_h1/inspect_exact_target and Recovery archive-typed-fixture proposal cover structural/detached independent typed candidate only. Actual source needs full semantic archive proof incl later corruption and current retention/erasure under original lease. Query must not scan WAL or infer absence from incomplete proof.

**TEST-78B343F685B733A2C88A-R240-01 (NotRun; verifies REQ-78B343F685B733A2C88A-R240-01).** Omitted middle reservation, stale source, later semantically invalid old-version, missing exact commit, unknown pin: no ordinary point result.

Controlling proposal: [Temporal master](../../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
