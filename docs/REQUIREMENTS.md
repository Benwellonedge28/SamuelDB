---
document_id: "SDB-DOC-EC360347EB95E1785983"
title: "Normative requirement candidates"
document_type: "master-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/REQUIREMENTS"
contract_level: 0
design_path: "docs/REQUIREMENTS.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["SDB-01","SDB-02","SDB-03","SDB-04","SDB-05","SDB-06","SDB-07","SDB-08","SDB-09","SDB-10","SDB-11","SDB-12"]
prior_document_sha256: "dc7ffbef1b45a032fd9a0043cf6bba799263a14b826b7db3ae3e28667360901d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "182c7361b1605e8f03ccd37bb0c67c5275ed5931e30984e3dd82b35b2df2206b"
coverage_review: {"role":"master-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Normative requirement candidates
These are proposed requirements. “Pass” requires executable evidence from the named release gate. This is not a certification report.

| ID | Requirement | Owner / verification |
|---|---|---|
| SDB-01 | No foundation dependency on an application, host shape, topology or concrete provider. | [Foundations](design/01-foundations.md): architecture graph; G1. |
| SDB-02 | Preserve exact integers/decimals/rationals with no fixed semantic digit ceiling; charge finite resource budgets and reject inexact operations explicitly. | [Numeric](design/03-numeric.md): reference/oracle vectors; G1. |
| SDB-03 | Canonical logical bytes, explicit formats, and fail-closed unknown required capabilities. | [Formats](design/04-formats-storage.md): goldens, backward open tests; G2. |
| SDB-04 | Publish native durable success only after qualifying persisted decision; resolve uncertain outcomes without duplicating effects. | [Transactions](design/05-transactions-recovery.md): crash/replay matrix; G2. |
| SDB-05 | Serializable claims require predicate/write conflict coverage, coherent catalog and atomic visibility. | [Isolation](transactions/ISOLATION.md): history oracle; G2. |
| SDB-06 | Bind every access path, cursor, spill and backup to scoped authorization. | [Security](design/10-security-governance.md): surface/tenant tests; G3. |
| SDB-07 | Maintain backup chain, verify isolated restore and advertise measured RPO/RTO per profile. | [Operations](design/11-backup-operations.md): restore drills; G2/G3. |
| SDB-08 | Deployed consensus groups fence owners and do not provide strong service without quorum. | [Distribution](design/08-distributed.md): history checker and fault matrix; G4. |
| SDB-09 | Surface offline conflict/pending status, resumable CDC semantics and retention limits. | [Sync and streams](design/09-sync-stream-ingestion.md): reconnect/replay fixtures; G5. |
| SDB-10 | Make adaptation reversible and explainable; never change precision, authorization or durability. | [Adaptive](design/13-adaptive-advanced.md): holdout/rollback test; G6. |
| SDB-11 | Keep application accounting policy outside SamuelDB; migrate through tested, fenced consumer adapters. | [Vimbai](design/14-vimbai-migration.md): synthetic parity and rollback evidence; integration gate. |
| SDB-12 | Publish release/capability/version scope with explicit unsupported modes and independently reproducible evidence. | [Quality](design/15-quality-release.md): profile release dossier; every gate. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L1: Normative requirement candidates | Review section |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L2: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L2: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
