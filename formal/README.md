---
document_id: "SDB-DOC-49DCAD31F899E3ADCB22"
title: "Formal specification design"
document_type: "reference-and-navigation"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "formal/README"
contract_level: null
design_path: "formal/README.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "230d5f3fc82cc83416e27cc41de46807a2969d336ef7a0a0f2abe72c07672ed1"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "61dbf92b226aeeb4e71cfc559c5e5c2b1ee41b85f57b3c2816ae9d282169d2bf"
coverage_review: {"role":"reference-and-navigation","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Formal specification design

No model code is included. [Formal methods](../docs/correctness/FORMAL_METHODS.md) governs the verification plan. Model local commit plus crash/replay before consensus. Track assumptions, invariants, safety/liveness, bounds, counterexamples and implementation-event mapping. Planned model groups: transactions, MVCC, WAL, recovery, replication and consensus.


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This reference-and-navigation is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
