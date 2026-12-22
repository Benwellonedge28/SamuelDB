---
document_id: "SDB-DOC-C45F7A97DB0C0E9A4CB0"
title: "Migrations"
document_type: "engineering-guidance"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/developer/MIGRATIONS"
contract_level: null
design_path: "docs/developer/MIGRATIONS.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "9fa3c1dd49cba7a279d9bf9d67ee79f35e926a42b06f8f3b859e21119f1c1f47"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7df2d409eee2a182d16575efb6fff0e539022a19fe418348919b222c13faa61e"
coverage_review: {"role":"engineering-guidance","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Migrations

**Status:** proposed design.

## Design decision
Give migrations explicit source/target profiles, data map, manifests, reconciliation and cutover/rollback plan.

## Operational contract
Keep staged writes isolated or deduped by verified coordinate and fence the old source on publish. Lossy conversions require explicit policy.

## Acceptance evidence
Exercise Vimbai synthetic fixtures, precision mismatch, restart mid-import and recovery of writes after cutover.

[Parent subsystem contract](../design/14-vimbai-migration.md).


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This engineering-guidance is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
