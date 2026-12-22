---
document_id: "SDB-DOC-00D0F416F98D12D35825"
title: "Streaming Api"
document_type: "engineering-guidance"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/developer/STREAMING_API"
contract_level: null
design_path: "docs/developer/STREAMING_API.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "a98b537279c48a1f38f38978bfd9c7222cc0ad095ca24dda0c06f812a7ea901c"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6a0f7d44ae31763f1f21fb43f7e4a17d56db021fcc2b277df9e29d54095d9b31"
coverage_review: {"role":"engineering-guidance","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Streaming Api

**Status:** proposed design.

## Design decision
Expose authorization-scoped cursor, schema version, fence, transaction markers and retention semantics.

## Operational contract
Use bounded batches, cancellation, flow control and resume position. Expired positions require a fresh snapshot; expose terminal status.

## Acceptance evidence
Exercise slow consumers, load shedding, missing log and replay with no partial/invisible transaction disclosure.

[Parent subsystem contract](../design/09-sync-stream-ingestion.md).


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This engineering-guidance is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
