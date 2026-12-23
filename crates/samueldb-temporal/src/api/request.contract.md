---
document_id: "SDB-DOC-37C0C1E7630E4B95C59E"
title: "Proposed Temporal phase-1 contract: src/api/request.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/src/api/request.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/src/api/request.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/src/api/request.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-37C0C1E7630E4B95C59E-R230-01","REQ-37C0C1E7630E4B95C59E-R230-02","REQ-37C0C1E7630E4B95C59E-R239-01","REQ-37C0C1E7630E4B95C59E-R240-01"]
test_ids: ["TEST-37C0C1E7630E4B95C59E-R230-01","TEST-37C0C1E7630E4B95C59E-R230-02","TEST-37C0C1E7630E4B95C59E-R239-01","TEST-37C0C1E7630E4B95C59E-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-37C0C1E7630E4B95C59E-R230-01","test":"TEST-37C0C1E7630E4B95C59E-R230-01","status":"NotRun"},{"requirement":"REQ-37C0C1E7630E4B95C59E-R230-02","test":"TEST-37C0C1E7630E4B95C59E-R230-02","status":"NotRun"},{"requirement":"REQ-37C0C1E7630E4B95C59E-R239-01","test":"TEST-37C0C1E7630E4B95C59E-R239-01","status":"NotRun"},{"requirement":"REQ-37C0C1E7630E4B95C59E-R240-01","test":"TEST-37C0C1E7630E4B95C59E-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — src/api/request.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns own the temporal orchestration request envelope, not the underlying commit scalar or source identity. It binds the requested exact after-base CommitThrough coordinate to the independently admitted host history source and current operation scope by borrowed opaque references.

## Does not own

Do not own parsing, SQL/SDL tokens, StoreID, typed lineage identity, policy credentials, history source verification, cursor issuance, new on-disk format, or logical transaction position allocation.

## Responsibility and integration

```text
Host/source owner and optional language-api neutral request
    ↓
exact Temporal request envelope
    ↓
exact_commit orchestration. Keep actual current authority and resource custody in originating owner.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-37C0C1E7630E4B95C59E-R230-01.** Conceptual inputs: target positive existing u64 D1C position, opaque immutable selected source and expected exact source scope/profile, independent current authorization context. No raw path/digest/cursor accepted as authority. n strictly after base; equals base is distinct BASE operation not admitted here; before-base, zero, unknown/incomparable source refuse. No owner lookup until current visibility admission permits.

**REQ-37C0C1E7630E4B95C59E-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-37C0C1E7630E4B95C59E-R230-01 (NotRun; verifies REQ-37C0C1E7630E4B95C59E-R230-01).** Use base frontier 5, targets 0/4/5/6/u64::MAX, and independent same-label foreign source. Only exact after-base candidate enters resolver; u64::MAX must not wrap and still demands exact coverage; unsupported/foreign or stale attempt exposes no source existence.

**TEST-37C0C1E7630E4B95C59E-R230-02 (NotRun; verifies REQ-37C0C1E7630E4B95C59E-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [116-sdl-t1-historical-query-profile.md](../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) · [context.contract.md](../../../samueldb-core/src/context.contract.md) · [temporal_context.contract.md](../../../samueldb-types/src/temporal_context.contract.md) · [authorization.contract.md](../../../samueldb-security/src/authorization.contract.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-37C0C1E7630E4B95C59E-R239-01.** Retain original source handle by borrow and independent B1 base/expected H1 identity, positive u64 n strictly after base. NonZeroU64 or equivalent checked representation is only candidate; no clock conversion. Caller cannot provide current authorization Boolean or copied B1Cut/StructuralCut/HistoricalScope as proof.

**TEST-37C0C1E7630E4B95C59E-R239-01 (NotRun; verifies REQ-37C0C1E7630E4B95C59E-R239-01).** Base5 test 0/4/5/6/u64::MAX only n>5 eligible after rights, max never wraps and needs exact coverage; foreign/mode2/refused source nondisclosing.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../../samueldb-query/src/execution/historical.rs) · [crates/samueldb-security/src/authorization.rs](../../../samueldb-security/src/authorization.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-37C0C1E7630E4B95C59E-R240-01.** Alias first point request to proposed Query HistoryPointRequest<'a>{commit:NonZeroU64,object:[u8;16],key:Value<'a>,projection:charged ordered IDs}. Positive n>base F only; preauthorize immutable object and requested fields, key use and presence before source metadata. No string name or clock, arbitrary caller source digest or grant.

**TEST-37C0C1E7630E4B95C59E-R240-01 (NotRun; verifies REQ-37C0C1E7630E4B95C59E-R240-01).** Base0 target1, typed exact wide key and authorized projection; n0/equal/base, foreign ledger, denied one field or key/presence, duplicate/empty IDs: refuse, zero protected lookup.

Controlling proposal: [Temporal master](../../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
