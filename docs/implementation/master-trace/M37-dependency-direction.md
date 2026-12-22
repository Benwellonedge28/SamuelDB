---
document_id: "SDB-DOC-2364B32C3FCB861A9F70"
title: "§37: Dependency Direction"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M37-dependency-direction"
contract_level: 5
design_path: "docs/implementation/master-trace/M37-dependency-direction.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "f1672a5d15b110c4edca28d6f0501a721afd27acfb5bf3e251f8aff54c658c50"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8f83d13e4a08c6f265ce0194c989bba2297130463db14015034af26b16481197"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §37: Dependency Direction

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2387-L2433). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M37-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2387-L2387) | The architecture must prevent circular dependencies. | Cross-cutting | [Dependency Rules](../../architecture/DEPENDENCY_RULES.md): Checks foundational outbound dependency direction and absence of architectural cycles; conceptual diagram is not unconditional permission. |
| [M37-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2389-L2389) | Foundational crates must not depend on higher-level application features. | Cross-cutting | [Dependency Rules](../../architecture/DEPENDENCY_RULES.md): Checks foundational outbound dependency direction and absence of architectural cycles; conceptual diagram is not unconditional permission. |
| [M37-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2391-L2391) | A recommended dependency direction is: | Cross-cutting | [Dependency Rules](../../architecture/DEPENDENCY_RULES.md): Checks foundational outbound dependency direction and absence of architectural cycles; conceptual diagram is not unconditional permission. |
| [M37-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2393-L2429) | Fenced Dependency Direction artifact; 35 content lines. error / +---- resource | Cross-cutting | [Dependency Rules](../../architecture/DEPENDENCY_RULES.md): Checks foundational outbound dependency direction and absence of architectural cycles; conceptual diagram is not unconditional permission. |
| [M37-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2431-L2431) | This is a conceptual dependency guide, not permission for every crate to depend on every crate above it. | Cross-cutting | [Dependency Rules](../../architecture/DEPENDENCY_RULES.md): Checks foundational outbound dependency direction and absence of architectural cycles; conceptual diagram is not unconditional permission. |
| [M37-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2433-L2433) | Exact dependencies must be documented in each crate's Cargo.toml and architectural decision records. | Cross-cutting | [P-SAFE: Safe Rust only and per-source contract gate](../52-safe-rust-and-contract-governance.md): Manifest/ADR design and effective build closure policy; proposed Cargo files are not runtime evidence. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
