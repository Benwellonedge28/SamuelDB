---
document_id: "SDB-DOC-35962498482B359E0A0B"
title: "§56: Decisions to Adopt"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M56-decisions-to-adopt"
contract_level: 5
design_path: "docs/implementation/master-trace/M56-decisions-to-adopt.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F02","F05","F08","F09","F11","F17","F18","F50","F52","F53","F82"]
prior_document_sha256: "c1103fcd655c889acec4f33d1c12324d7d873587877c625241f1546d4665ca81"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d45050e786d47c415d6de19c3f67d684d0a7483b2c196e788ef64a87da575c34"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §56: Decisions to Adopt

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3106-L3130). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M56-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3106-L3106) | / Area / Proposed decision / | Cross-cutting | [Implementation defaults and remaining non-coding decisions](../19-implementation-decisions.md): Decision inventory distinguishes proposed and qualified |
| [M56-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3108-L3108) | / Product name / SamuelDB / | Cross-cutting | [Foundations and authority](../../design/01-foundations.md): SamuelDB product name is the umbrella design identity |
| [M56-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3109-L3109) | / Product identity / Universal Adaptive Database Engine / | Cross-cutting | [Foundations and authority](../../design/01-foundations.md): Universal Adaptive Database Engine is positioning, not supported capability claim |
| [M56-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3110-L3110) | / Implementation / Native Rust / | Cross-cutting | [P-SAFE: Safe Rust only and per-source contract gate](../52-safe-rust-and-contract-governance.md): Native Safe Rust only; transitive/project closure verified |
| [M56-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3111-L3111) | / Architecture / Modular Rust workspace / | Cross-cutting | [Workspace ownership and file register](../../design/19-workspace-file-plan.md): Modular workspace and meaningful planned owners |
| [M56-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3112-L3112) | / First major consumer / Vimbai / | Roadmap | [Vimbai reference integration and migration](../../design/14-vimbai-migration.md): Vimbai first design consumer; integration not implemented or active |
| [M56-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3113-L3113) | / Database ownership / Independent product / | Cross-cutting | [Foundations and authority](../../design/01-foundations.md): Independent database product preserves application boundary |
| [M56-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3114-L3114) | / Numerical system / Arbitrary precision / | Existing | [F05: Canonical arbitrary-width signed integers](../features/F05.md): Arbitrary-precision integer foundations plus exact numeric sibling contracts |
| [M56-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3115-L3115) | / Semantic ceilings / No arbitrary fixed ceilings / | Cross-cutting | [F02: Budgeted admission, accounting and cancellation](../features/F02.md): Explicit budget limits instead of arbitrary numeric-semantic caps |
| [M56-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3116-L3116) | / Resource limits / Explicit and configurable / | Existing | [F02: Budgeted admission, accounting and cancellation](../features/F02.md): Inspectable configurable reservations and refusal semantics |
| [M56-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3117-L3117) | / Data model / Universal multi-model / | Existing | [Feature contracts for universal data models](../08-model-feature-contracts.md): Models share logical semantics, typed fields and capability profiles |
| [M56-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3118-L3118) | / Storage / Native storage engine / | Existing | [F09: Native F1 storage and durable authority slots](../features/F09.md): Native durable provider qualified with explicit operating evidence |
| [M56-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3119-L3119) | / Encoding / Canonical and versioned / | Existing | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): Canonical versioned values and exact bytes |
| [M56-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3120-L3120) | / Transactions / ACID and MVCC / | Existing | [F11: WAL decisions, atomic visibility and deterministic replay](../features/F11.md): ACID and MVCC staged/journaled visibility with authoritative transaction decisions |
| [M56-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3121-L3121) | / Query system / Multiple interfaces, shared logical plans / | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): Different surfaces share typed binding and logical plans |
| [M56-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3122-L3122) | / Indexing / Pluggable providers / | Existing | [F18: B-tree and hash exact derived indexes](../features/F18.md): Pluggable derived index providers not authoritative over base data |
| [M56-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3123-L3123) | / Adaptation / Initially advisory / | Existing | [F52: Adaptive intelligence coordination](../features/F52.md): Advisory by default, scoped gated mutations later |
| [M56-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3124-L3124) | / Distributed deployment / Incremental implementation / | Cross-cutting | [Implementation order, acceptance IDs and release evidence](../18-conformance-and-implementation-order.md): Distributed implementation begins only after local foundation gates |
| [M56-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3125-L3125) | / Security / Foundational / | Cross-cutting | [F82: Defensive assurance and foundational compatibility gates](../features/F82.md): Security, threat scope and qualification required early |
| [M56-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3126-L3126) | / Recovery / Foundational / | Cross-cutting | [ACID transactions, WAL, MVCC, checkpoint and recovery](../../design/05-transactions-recovery.md): Recovery and replay safety part of local core |
| [M56-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3127-L3127) | / Extensions / Registry and provider contracts / | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Signed registry manifest/provider and effect capabilities |
| [M56-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3128-L3128) | / Hardware / Capability discovery / | Existing | [F50: Alternate hosts and accelerators](../features/F50.md): Hardware differences negotiated and independently qualified |
| [M56-023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3129-L3129) | / Compatibility / Long-term versioned formats / | Cross-cutting | [Roadmap, interfaces and capability gates](../../design/16-roadmap-compatibility.md): Long-term compatibility only per declared version/profile |
| [M56-024](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3130-L3130) | / Development / File-by-file, phase-gated / | Cross-cutting | [Companion Rust contracts: scope and review](../53-rust-contract-template-and-coverage.md): Exact source siblings and phase/evidence gating |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
