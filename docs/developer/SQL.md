---
document_id: "SDB-DOC-DD5E79DE8D428E5749C5"
title: "Sql"
document_type: "engineering-guidance"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/developer/SQL"
contract_level: null
design_path: "docs/developer/SQL.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "800fa723df4b77339be64c6cd85f790b655e7789429dea30312121508fa28017"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2a83fa1d2fa573d9a66549a823dd2ffe701a08323da8aa630769d7a984261c9d"
coverage_review: {"role":"engineering-guidance","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Sql

**Status:** proposed design.

## Design decision
Declare a small relational SQL profile with bind parameters, transactions, constraints and selected queries.

## Operational contract
Document reserved words, type/NULL/coercion semantics and unsupported PostgreSQL/SQLite features; compatibility is not implied by syntax.

## Acceptance evidence
Conformance fixtures for grammar, typed result and error behavior, plus divergence cases from reference dialects.

[Parent subsystem contract](../design/06-query-index.md).


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This engineering-guidance is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
