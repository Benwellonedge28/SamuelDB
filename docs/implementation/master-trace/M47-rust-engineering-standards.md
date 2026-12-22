---
document_id: "SDB-DOC-1247297448A55A21A6B4"
title: "§47: Rust Engineering Standards"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M47-rust-engineering-standards"
contract_level: 5
design_path: "docs/implementation/master-trace/M47-rust-engineering-standards.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F56","F81"]
prior_document_sha256: "58d1525868586a9185614d581634633a9820ea60f61884449deb198ce3e8c088"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d3f5b95d57c4d30d370120c9857bc215632cee912cf2eefc77da325ca08ee6a6"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §47: Rust Engineering Standards

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2919-L2928). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M47-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2919-L2919) | Proposed baseline: | Cross-cutting | [Engineering conventions, dependency candidates and CI gates](../../design/20-engineering-and-dependencies.md): Engineering baseline intentionally a proposal pending real workspace |
| [M47-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2921-L2921) | - Rust 1.97 or newer, after confirming toolchain availability. | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Verify actual pinned compiler availability; no assumed 1.97 qualification |
| [M47-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2922-L2922) | - Edition 2021. | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Proposed edition 2021 checked against selected manifest and toolchain |
| [M47-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2923-L2923) | - No unsafe. | Cross-cutting | [P-SAFE: Safe Rust only and per-source contract gate](../52-safe-rust-and-contract-governance.md): Safe Rust only; no unsafe, FFI or reviewed exception |
| [M47-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2924-L2924) | - Explicit dependency versions. | Cross-cutting | [Engineering conventions, dependency candidates and CI gates](../../design/20-engineering-and-dependencies.md): Record exact lock and target-specific resolved dependency review |
| [M47-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2925-L2925) | - Reproducible builds. | Existing | [F56: Compatibility, CI and evidence register](../features/F56.md): Reproduce and verify package/source graph for qualified build |
| [M47-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2926-L2926) | - Workspace-wide linting. | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Workspace-wide Clippy and forbid-unsafe target expansion lane named |
| [M47-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2927-L2927) | - Documented public APIs. | Existing | [F81: Ecosystem releases and deterministic documentation generation](../features/F81.md): Document exact supported public APIs and compatibility from manifest |
| [M47-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2928-L2928) | - No unreviewed binary or storage-format changes. | Cross-cutting | [F56: Compatibility, CI and evidence register](../features/F56.md): Incompatible storage/binary changes require independent review, versions and verified migration |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
