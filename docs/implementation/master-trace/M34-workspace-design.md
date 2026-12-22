---
document_id: "SDB-DOC-C75E73DB13E8B0386978"
title: "§34: Workspace Design"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M34-workspace-design"
contract_level: 5
design_path: "docs/implementation/master-trace/M34-workspace-design.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F56"]
prior_document_sha256: "4dee4c524a737b1e42eb831a5fd71fc65de180fdbf28b1f67daa8e7dc0aad7c0"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a7396655c6582a3e00e5ec85828c92bd897a4ce4d783f765dae75e7e6b446778"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §34: Workspace Design

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1344-L1357). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M34-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1344-L1344) | SamuelDB should begin as a Rust workspace. | Cross-cutting | [Workspace ownership and file register](../../design/19-workspace-file-plan.md): Planned native workspace, no implication existing crates |
| [M34-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1346-L1346) | Not every directory needs to become an independent crate. Crates should be created where they represent meaningful, independently testable architectural boundaries. | Cross-cutting | [Companion Rust contracts: scope and review](../53-rust-contract-template-and-coverage.md): Pair source and contract; qualify crate only when ownership/dependency boundary exists |
| [M34-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1348-L1348) | The initial workspace should remain manageable and should not create dozens of empty or premature crates. | Cross-cutting | [Companion Rust contracts: scope and review](../53-rust-contract-template-and-coverage.md): No speculative empty crates or placeholder source required |
| [M34-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1350-L1350) | Recommended baseline: | Cross-cutting | [Engineering conventions, dependency candidates and CI gates](../../design/20-engineering-and-dependencies.md): Baseline toolchain and engineering qualification active design only |
| [M34-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1352-L1352) | - Rust 1.97 or newer as the proposed toolchain target, subject to verification of actual toolchain availability. | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Conditional 1.97-or-later proposal anchored to verified locked toolchain, no availability claim |
| [M34-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1353-L1353) | - Rust edition 2021. | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Proposed edition 2021 is verified from future manifest and selected toolchain |
| [M34-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1354-L1354) | - No unsafe Rust. | Cross-cutting | [P-SAFE: Safe Rust only and per-source contract gate](../52-safe-rust-and-contract-governance.md): Binding forbid unsafe across source, generated/dependency closure and optional targets |
| [M34-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1355-L1355) | - Explicit dependency management. | Cross-cutting | [Engineering conventions, dependency candidates and CI gates](../../design/20-engineering-and-dependencies.md): Review resolved locked graph per supported target/profile |
| [M34-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1356-L1356) | - Reproducible builds. | Cross-cutting | [F56: Compatibility, CI and evidence register](../features/F56.md): Artifact/source digests and reproducible-build evidence recorded separately |
| [M34-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1357-L1357) | - Workspace-wide formatting, checking, testing, and linting. | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Exact named formatting, compile, testing and lint matrix now reconciled |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
