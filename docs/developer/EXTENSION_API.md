---
document_id: "SDB-DOC-59361F877B968FE5F3F0"
title: "Extension Api"
document_type: "engineering-guidance"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/developer/EXTENSION_API"
contract_level: null
design_path: "docs/developer/EXTENSION_API.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "4acbcc8802ed8ceaa4d7017a53c621b9a43b79cb12ba761a48cd4616181f0c1b"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "93daea73fbf9e72971d0f0b3220dd522629c46bd2b8aa0d0dcb1d19a8c4b19dd"
coverage_review: {"role":"engineering-guidance","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Extension Api

**Status:** proposed design.

## Design decision
Version an explicit host/provider interface and manifest with requested features and authority scope.

## Operational contract
Host refuses unavailable capability or ABI. Publish lifecycle, deterministic hooks, ownership of buffers and safe error handling.

## Acceptance evidence
Use toy extension for conformance and deliberately incompatible/over-budget fixture for refusal behavior.

[Parent subsystem contract](../design/12-interfaces-extensions.md).


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This engineering-guidance is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
