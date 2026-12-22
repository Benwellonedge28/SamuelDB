---
document_id: "SDB-DOC-34AADDE283D6BEB8AC3E"
title: "§48: Required Commands"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M48-required-commands"
contract_level: 5
design_path: "docs/implementation/master-trace/M48-required-commands.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "49b856c25242deb08323e2bc794fcaf3cfcb350908a0850540164c27b4168935"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6cb532c8500c7354869e404f7515e00a055a520a0a3cdbf40620cdd1be983c9b"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §48: Required Commands

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2932-L2954). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M48-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2932-L2940) | Fenced Required Commands artifact; 7 content lines. cargo fmt --all -- --check cargo check --workspace --all-targets | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Preserve exact format, compile, test and lint command labels as unexecuted verification |
| [M48-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2942-L2942) | Additional checks: | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Distinct dependency, release and graph lanes require evidence |
| [M48-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2944-L2952) | Fenced Required Commands artifact; 7 content lines. cargo audit cargo deny check | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Audit/deny/tree and release profile tests require approval and qualified evidence |
| [M48-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2954-L2954) | The exact security tools and their versions should be pinned and documented. | Added | [Required verification lanes and reproducibility contract](../master-subdesigns/M48-required-verification-lanes.md): Exact verified security tool and version pinned for each admitted lane |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
