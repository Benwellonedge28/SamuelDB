---
document_id: "SDB-DOC-6A768959912307F3D936"
title: "Security, privacy, tenancy, governance and extensions"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/10-security-governance"
contract_level: 1
design_path: "docs/design/10-security-governance.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "3d88799569a5cb85479faef399e1422ac4c398859fa004dc1daf2df9699aeece"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "25fddcae666d9c85f1bf41d3da0c6e895ff6ac7f85440a6830d53969fe6191e5"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Security, privacy, tenancy, governance and extensions
**Status: proposed.** Protect embedded, standalone and replicated deployments. Default deny and separate data-plane and admin-plane authority.
 
Identity returns principal, tenant scope and credential attributes. Tenant binding is authorized, never accepted from an untrusted header. RBAC and ABAC authorize operations, fields, row predicates, snapshots, imports/exports, queries, caches, indices and long-lived streams. Cache keys are tenant and policy scoped. On policy changes, stop or reauthorize long-lived readers at the stated boundary. Break-glass is separately audited and time limited. Separate model/business restrictions from database controls.
 
Use reviewed crypto and unique per-key nonces. Bind database/tenant, format and record purpose as AEAD associated data; verify before interpretation. Rotate to a new writer incarnation and key namespace on fork/restore or before nonce exhaustion. Custodian controls wrapping, use, recovery and revocation; no key material in logs. Catalog records key versions, migration progress and disabled credentials. Audit commits security evidence at decision boundaries and periodically externally anchors signed checkpoints if tamper evidence is required. Policies cover classification, masking, legal hold, retention, residency and deletion including backups; erasure is not instantaneous while disconnected replicas/retained copies exist.
 
Extensions use scoped capabilities, isolation, version negotiation, budgets and deterministic restrictions. Default deny access to raw storage, keys, host, network, wall clock and random; no extension replaces transactional or authorization authority. Untrusted query and format parsers share bounded resource controls. No publicly exposed production configuration until independent review.
 
## Evidence
Threat-model untrusted client, local device, operator, tenant, network, plugin, backup and malicious dependency. Test each surface for cross-tenant access, error leakage, key rotation mid-crash, policy revocation, mis-scoped restore, audit gaps, extension denials and archive integrity.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L4: literal candidate | Review context |
| Scope | L4: literal candidate | Review context |
| Ownership | L8: literal candidate | Review context |
| Does not own | L4: literal candidate | Review context |
| Requirements | L6: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L4: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L11: literal candidate | Review context |
| Data model | L6: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | L1: Security, privacy, tenancy, governance and extensions | Review section |
| Privacy | L1: Security, privacy, tenancy, governance and extensions | Review section |
| Errors | L11: literal candidate | Review context |
| Reliability | L11: literal candidate | Review context |
| Recovery | L6: literal candidate | Review context |
| Persistence | L8: literal candidate | Review context |
| Serialization | L6: literal candidate | Review context |
| Compatibility | L8: literal candidate | Review context |
| Extensibility | L1: Security, privacy, tenancy, governance and extensions | Review section |
| Configuration | L4: literal candidate | Review context |
| Observability | L10: Evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L1: Security, privacy, tenancy, governance and extensions | Review section |
| Testing | L10: Evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L10: Evidence | Review section |
| Traceability | L6: literal candidate | Review context |
| Design decisions | L6: literal candidate | Review context |
| Risks | L11: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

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
