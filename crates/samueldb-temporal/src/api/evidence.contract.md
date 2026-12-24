---
document_id: "SDB-DOC-D3F30899DF349534FE21"
title: "Proposed Temporal phase-1 contract: src/api/evidence.rs"
document_type: "proposed-implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-temporal/src/api/evidence.rs"
contract_level: 4
design_path: "crates/samueldb-temporal/src/api/evidence.contract.md"
implementation_path: null
proposed_implementation_path: "crates/samueldb-temporal/src/api/evidence.rs"
parent_contract: "crates/samueldb-temporal/SAMUELDB-TEMPORAL.md"
parent_basis: "Temporal reconciled proposal; upstream owner authority preserved"
dependencies: []
dependency_status: "proposed only; no active source registration, Cargo member, feature, edge or runtime authority"
requirement_ids: ["REQ-D3F30899DF349534FE21-R230-01","REQ-D3F30899DF349534FE21-R230-02","REQ-D3F30899DF349534FE21-R239-01","REQ-D3F30899DF349534FE21-R240-01"]
test_ids: ["TEST-D3F30899DF349534FE21-R230-01","TEST-D3F30899DF349534FE21-R230-02","TEST-D3F30899DF349534FE21-R239-01","TEST-D3F30899DF349534FE21-R240-01"]
referenced_requirement_ids: ["REQ-27D04641D5B55A4C53A2-001","REQ-27D04641D5B55A4C53A2-002","REQ-27D04641D5B55A4C53A2-004"]
paired_requirement_tests: [{"requirement":"REQ-D3F30899DF349534FE21-R230-01","test":"TEST-D3F30899DF349534FE21-R230-01","status":"NotRun"},{"requirement":"REQ-D3F30899DF349534FE21-R230-02","test":"TEST-D3F30899DF349534FE21-R230-02","status":"NotRun"},{"requirement":"REQ-D3F30899DF349534FE21-R239-01","test":"TEST-D3F30899DF349534FE21-R239-01","status":"NotRun"},{"requirement":"REQ-D3F30899DF349534FE21-R240-01","test":"TEST-D3F30899DF349534FE21-R240-01","status":"NotRun"}]
runtime_evidence: "NotRun"
maturity: "D2-candidate; actual owner interface and reviewed graph remain held"
---

# Proposed implementation contract — src/api/evidence.rs

This design is not registered in the protected D0 source-companion inventory. The colocated proposed source path is explicit in metadata; `implementation_path` remains null until separate owner-approved admission. No Rust, manifest, feature selection or provider activation is performed by this document.

## Ownership

This file owns compare exact returned target metadata against original temporal envelope and original accepted owner handle. Prepare private coherent historical evidence mapping for Query, without minting a trusted snapshot or public disclosure.

## Does not own

Do not construct cryptographic proof, history coverage, authorization token, terminal/receipt, archive identity, pin, or public successful rows. Actual authority remains independently supplied by source and Query output gate.

## Responsibility and integration

```text
Backup/recovery exact cutoff evidence + historical catalog/context references
    ↓
evidence adapter
    ↓
existing Query historical consumer following current authorization and coherent source recheck.
```

Actual cross-owner proofs come only from the authoritative scoped interfaces; no direct cross-crate edge is asserted here. The initial design is language- and consumer-independent. All reference paths below are existing checked contracts, not newly selected dependencies.

## Exact contract

**REQ-D3F30899DF349534FE21-R230-01.** Fields retained only as owner-provided typed references: original accepted source/profile/lineage, requested commit, effective frontier n, catalog/policy epochs, exact final included commit terminal coordinate and coverage, explicit exclusions. Identical row value does not justify substituting a later abort at n, later commit, different descriptor or scope. Unknown evidence unavailable. Archived policy is contextual, not current grant. No public raw constructor or serializable lease.

**REQ-D3F30899DF349534FE21-R230-02.** All applicable checks MUST precede any externally visible result. Bound inspection/mapping work, original grants and cancellation remain with actual admitted owner; release own private temporary buffers or references on refusal. Never infer permission from archived policy, numeric agreement, equal digest or elapsed time; do not disclose protected source metadata or partial rows. No semantic count/time cap is introduced; the existing selected D1C commit coordinate uses u64, checked overflow and explicit unavailable history rather than migration by assumption. Safe Rust only.

## Delivery, errors and persistence boundary

Private in-process exact metadata/intent only; shared Error and owner classifications govern failures. Distinguish denied/unavailable/uncovered/incomparable/unsupported without exposing unauthorized presence. No new error codes or external wire format. Serialization is inapplicable to live opaque leases and grants; any future inert selector encoding must use independently approved existing Encoding owner. No physical state mutation or recovery performed here. Deterministic comparison is conditional on unchanged exact owner inputs, not a global clock or actual runtime readiness.

## Verification and traceability

**TEST-D3F30899DF349534FE21-R230-01 (NotRun; verifies REQ-D3F30899DF349534FE21-R230-01).** Return exact positive owner evidence at commit 6, then independently change extent identity, selected commit, physical terminal kind, historical epoch, current authority or coverage. All mismatches refuse; later same-frontier abort must not appear in commit evidence. Final Query release remains unqualified.

**TEST-D3F30899DF349534FE21-R230-02 (NotRun; verifies REQ-D3F30899DF349534FE21-R230-02).** Inject insufficient resource/cancel, revoked or foreign same-label source context, and failure to retain/release original dependencies; require exact scoped refusal, no substitute current cut or data, and explicit owner cleanup accounting. Verify no unapproved crate dependency/feature, Rust source, wire format, or externally visible authority is asserted. Actual runtime evidence remains NotRun.

References: [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [116-sdl-t1-historical-query-profile.md](../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) · [metadata.contract.md](../../../samueldb-catalog/src/metadata.contract.md) · [historical.contract.md](../../../samueldb-query/src/execution/historical.contract.md) · [authorization.contract.md](../../../samueldb-security/src/authorization.contract.md).

## Remaining prerequisite decisions

Exact owner-approved sealed/injected HistorySource interface and current authorization/pin/release lifetime; exact initial B1/H1 version/profile integration (mode2 and mode3 never silently interchangeable); independent implementation and actual verification, policy inventory registration and reviewed dependency graph. D4 not certified.


## Revision 239 — Exact owner reconciliation and bounded integration

**REQ-D3F30899DF349534FE21-R239-01.** Backup StructuralCut exact store/base+extent footers/writer,file,ordinal,kind/F/H compared to independently prepared expectation; cut() is inert. Recovery HistoricalCut has F/E/H/physical, terminal/commit/abort counts, scope MediaTuple+manifest/active digest. Neither substitutes other; missing archive E/policy epoch, typed base/replay/current rights and owner pin require independent owner adapter. No copied receipt or exposed later selected-state fields.

**TEST-D3F30899DF349534FE21-R239-01 (NotRun; verifies REQ-D3F30899DF349534FE21-R239-01).** Equal F/H but changed footer, MediaTuple, kind, E/policy or lease; missing policy cannot default to zero/current; later same-F abort wrong terminal, no ordinary output.

Source observations: [crates/samueldb-temporal/SAMUELDB-TEMPORAL.md](../../SAMUELDB-TEMPORAL.md) · [crates/samueldb-backup/src/point_in_time.rs](../../../samueldb-backup/src/point_in_time.rs) · [crates/samueldb-backup/src/restore.rs](../../../samueldb-backup/src/restore.rs) · [crates/samueldb-recovery/src/replay.rs](../../../samueldb-recovery/src/replay.rs) · [crates/samueldb-query/src/execution/historical.rs](../../../samueldb-query/src/execution/historical.rs) · [crates/samueldb-security/src/authorization.rs](../../../samueldb-security/src/authorization.rs).

No newly registered dependencies, implementation source, runtime qualification or D4 promotion. Proposed implementation_path remains null; all Temporal tests remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-D3F30899DF349534FE21-R240-01.** Alias to actual Backup structural cut and future Recovery archive semantic proof, exact original source and F/E/H/policy/locator; no retained-genesis scope conversion. Current Security + Core shared gate opaque witness controls release. Ordinary result exposes only selected F and permitted projection or authorized absent; no H/footer/physical locator/raw descriptor/later receipt. ArchiveTypedFixture proposal is inert only.

**TEST-D3F30899DF349534FE21-R240-01 (NotRun; verifies REQ-D3F30899DF349534FE21-R240-01).** Change source/footer, policy generation, locator/kind/selected F/E/H, stale attempt or ticket; no ordinary result. No typed fixture proof accepted as source authorization.

Controlling proposal: [Temporal master](../../SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.
