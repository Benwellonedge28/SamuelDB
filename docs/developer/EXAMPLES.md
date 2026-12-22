---
document_id: "SDB-DOC-5908F8E49FFD92880DAC"
title: "Examples"
document_type: "engineering-guidance"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/developer/EXAMPLES"
contract_level: null
design_path: "docs/developer/EXAMPLES.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "918b4b57779c51702d035ea7439068793d5f7d1073f0aca25cfc2926291fdacc"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "107b40ffb5bd22ac5864d5afefea4e8d4afd1b9d570cc8017ea5b95ee0c2c000"
coverage_review: {"role":"engineering-guidance","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Examples

**Status:** proposed design.

## Design decision
Design examples around smallest meaningful end-to-end behavior: offline write/restart, exact amounts, relations and isolated restore.

## Operational contract
Examples must declare needed profiles and use generated or synthetic values; no hidden dependencies on product state or credentials.

## Acceptance evidence
Future example CI confirms code compiles, produces stated results and rejects unsupported modes explicitly.

[Parent subsystem contract](../design/15-quality-release.md).


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This engineering-guidance is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
