---
document_id: "SDB-DOC-6C208054EB21177C88A2"
title: "Provenance grades, fixed validation and incident release"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/332-r049-provenance-and-incident-contract"
contract_level: 3
design_path: "docs/implementation/332-r049-provenance-and-incident-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F28","F36","F37","F66","F75"]
prior_document_sha256: "34c2ecb5dc087334ec8bbb901936c8e2b8177fc2ed7966836f6f7d5b06bbc798"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0b094e44f4a29eab78dc736a6d94d051cafc81a3d3e02a464b6dd6b1d6a44491"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Provenance grades, fixed validation and incident release

**Revision 049 candidate · F28/F36/F37/F66/F75.** Refines [lineage and ingestion](13-sync-cdc-and-ingestion.md), [query reproduction evidence](29-query-replay-and-evidence.md), [import replay](264-p088-import-replay-and-receipts.md) and [incident response](master-subdesigns/M50-incident-response-and-disclosure.md).

## Completeness is not a signature property

For each mandatory derivation input bind source authority/incarnation, scope, exact cut, immutable transformation version, and grade: locally verified, independently verified external input, externally asserted, or missing. Persist those bindings with required edges and the derived publish decision. Record inventory completeness separately from independent recomputability: the latter requires a complete mandatory set of inspectable verified inputs and an admitted reproducible transform. A signed destination receipt never upgrades weakest evidence. Scope-hidden input presence, identifiers and counts are unavailable to ordinary readers, including through error reason; independent verifier needs specific authority. Fixture signed local A + asserted B is not independently recomputable and adds no B evidence to a public result.

## Stable validation and rejected-row receipts

Pin validation rules, constraints/catalog epoch, exact source identity and source ordinals before admitting mutation. Distinguish PreviewOnly, DurableChunk and Complete; staging failures are private unless separately authorized. Publish each bounded admitted chunk's effects and canonical accepted/rejected dispositions digest and relevant scoped counts atomically. Rule changes pause restart at original epoch unless exact compatible continuation qualifies; otherwise create a new plan that references existing committed receipts without repeating them. Fixture two accepted and one rejected: lose reply after commit, retry returns same receipt; stricter later rules cannot recategorize or reapply prior rows.

## Incident state and containment are independent

Containment binds incident, exact artifact/scope, generation and pending authority outcomes. Release is an explicit separate CAS requiring current approval, fresh independent recovery proof and confirmed prior fence disposition; closing an incident or publishing a notice does not release any fence. Do not broadcast a private recovery artifact. After restart consult durable state before reinstating service. Fixture scope A fenced at 9; delayed proof from 8 cannot restore it, unrelated B remains available, and a passing liveness probe implies no permission to release.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: literal candidate | Review context |
| Scalability | L11: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L7: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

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
