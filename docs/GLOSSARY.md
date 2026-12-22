---
document_id: "SDB-DOC-A84B61A5EB74B2D97BB7"
title: "Glossary"
document_type: "reference-and-navigation"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/GLOSSARY"
contract_level: null
design_path: "docs/GLOSSARY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "95d0e7eed9db8241951d7257b261869c0126b5c82ebac69df15d7280ee6f2870"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b387737d756e18e401d57b5eb30608078e34b4dcba03117816ee5ba406990b36"
coverage_review: {"role":"reference-and-navigation","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# Glossary
| Term | Meaning |
|---|---|
| Authority | The one component allowed to define and change a given class of durable facts. |
| Capability | A versioned, negotiated behavior certified only for named profiles. |
| Commit coordinate | A scoped durable order position; positions from different shards are not directly comparable. |
| Incarnation | A fenced writer or store-generation identity, separate from a logical database ID. |
| MVCC | Multi-version concurrency control. Visibility is derived from a transaction snapshot and pending writes. |
| Serializable | Execution equivalent to some serial order within the declared scope; distinct from wall-clock strict ordering. |
| Linearizable | A single-operation history consistent with real-time ordering within its advertised scope. |
| WAL | Write-ahead log required for recovering durable decisions. Not lifetime audit retention. |
| Logical export | Portable versioned values and schema; independent of disk layout. |
| RPO / RTO | Observed data-loss window and elapsed restoration target for a particular failure scenario. |
| CDC | Change data capture, a subscription to scoped durable change records. |
| Approximate index | A mechanism whose declared result quality may differ from exact scan, e.g. ANN. |
| Fencing | Rejecting stale authority using incarnation, epoch or term. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This reference-and-navigation is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
