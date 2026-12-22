---
document_id: "SDB-DOC-4946F3107425678AAD2C"
title: "Rust Sdk"
document_type: "engineering-guidance"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/developer/RUST_SDK"
contract_level: null
design_path: "docs/developer/RUST_SDK.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "bcc7bd21a8ec78fdb59f96611960a0e147de86ff255e2b6266ce8be5af2fe012"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3991831800f96c3bdf9e8389b21533cbd33ac2f30572d4cdbd786c9026b06100"
coverage_review: {"role":"engineering-guidance","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Rust Sdk

**Status:** proposed design.

## Design decision
Expose scoped database/session/transaction handles, typed exact values and cancellable iterators.

## Operational contract
Separate ownership of client buffers, errors and commit receipt. Expose distinct remote vs embedded profiles without changing logical commands.

## Acceptance evidence
Compile and run examples when implemented, including forced restart, query cancel and typed unknown-commit resolution.

[Parent subsystem contract](../design/12-interfaces-extensions.md).


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This engineering-guidance is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
