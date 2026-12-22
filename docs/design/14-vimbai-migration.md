---
document_id: "SDB-DOC-5D518425B9EBC772A2D8"
title: "Vimbai reference integration and migration"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/14-vimbai-migration"
contract_level: 1
design_path: "docs/design/14-vimbai-migration.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "b0ffbb69d14d2c24e2e39654808103b41f2804a03053d7f8ba68c3439cc49fc7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7c47af7f6fd07911b0009ed24a063b44af7de1903a8b3c49bf311a1ad82a9265"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Vimbai reference integration and migration

**Revision 049:** [Scoped design refinement](../implementation/335-r049-consumer-integration-contract.md); this takes precedence for its named first profiles only.
**Status: proposed; no Vimbai checkout changed.** Vimbai is the first target consumer, not a dependency of the database. SamuelDB stores exact values and transactional facts. Vimbai owns Money, posting, ledger history, approvals and accounting controls.
 
1. Pin the future Vimbai integration commit. Locate its actual provider boundary, define mapping for currency/digits/scale, immutable journal IDs, policy scopes and book ownership. Use synthetic fixtures. No hardcoded book types, consumer names, accounts or financial workflow in SamuelDB core.
2. Implement any future adapter in the consumer. Compare reads, commit/abort decisions, exact balances and replay receipts with a qualified provider; shadow read or synthetic batch while the established store remains authoritative.
3. Stage canonical snapshots with checksum, immutable source position, complete row reconciliation and exact value verification. Verify rejected rows, protected reads, replay after restart, encrypted backup/restore and no duplicate postings. Never claim parity based only on a schema conversion.
4. Canary by explicit tenant/profile. Fence writers during verified cutover; record the last old and first new commit and verify receipts against application reports. No uncoordinated dual writes. Rollback must replay new writes back into the prior provider or show an exact restoration boundary, not silently discard them.
5. Keep production financial records on a qualified provider until supported devices, recovery, security, exact values and actual migration tests pass. Separate Android/desktop from standalone server and cluster.
 
## Readiness
Require integration evidence for end-to-end posting, ambiguous commits, partial failure, duplicate requests, negative exact amounts, schema upgrades, offline reconciliation and unauthorized access. Validate licensing and distribution before bundling; this design package does not change the repository license or offer legal conclusions.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L8: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L8: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L13: literal candidate | Review context |
| Algorithms | L7: literal candidate | Review context |
| State management | L8: literal candidate | Review context |
| Integration | L1: Vimbai reference integration and migration | Review section |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L6: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | L13: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Persistence | L6: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Extensibility | L6: literal candidate | Review context |
| Configuration | L6: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Interoperability | L7: literal candidate | Review context |
| Compliance | L6: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L8: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L13: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L1: Vimbai reference integration and migration | Review section |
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
